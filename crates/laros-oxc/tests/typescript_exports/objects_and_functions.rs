//! What an object type has beside its fields: parents, texts, functions, getters, and what it holds many of.

use super::check;

/// Each parent stands with its type arguments, also one that isn't in the file or is the type itself.
#[test]
fn an_interface_names_its_parents() {
    check(&[
        (
            "import type { Base } from \"./base\";
             import * as pg from \"pg\";
             export interface Row<T> extends Base<T>, pg.Row, Shape<T, string>, HTMLElement { id: string }
             interface Shape<A, B> { a: A; b: B }",
            "\
export Row type Row<unknown>
Row<T>
  extends \"./base\".Base<'T>
  extends \"pg\".Row
  extends Shape<'T, string>
  extends HTMLElement
  id: string
Shape<A, B>
  a: 'A
  b: 'B
",
        ),
        // An alias of an object type is a parent like any other.
        (
            "type Point = { x: number };
             export interface Dot extends Point {}",
            "\
export Dot type Dot
Dot
  extends Point
Point
  x: number
",
        ),
        (
            "export interface Loop extends Loop { a: string }
             export interface Egg extends Hen {}
             interface Hen extends Egg {}",
            "\
export Egg type Egg
export Loop type Loop
Egg
  extends Hen
Hen
  extends Egg
Loop
  extends Loop
  a: string
",
        ),
        (
            "interface Row { id: string }
             export interface Draft extends Omit<Row, \"id\"> { at: Date }",
            "\
export Draft type Draft
Draft
  extends worked-out(Omit<Row, \"id\">)
  at: Date
Row
  id: string
",
        ),
    ]);
}

#[test]
fn a_text_is_a_type_of_its_own() {
    check(&[(
        "export type Size = \"small\" | '2d' | \"a \\\"b\\\"\" | null;
         export type Row = { kind: \"row\"; size?: Size | number };
         export function open(kind: \"2d\"): Row;
         export function open(kind: string): string;
         export function open(kind: string): any {}",
        "\
export Row type Row
export Size type (\"small\" | \"2d\" | \"a \\\"b\\\"\" | null)
export open value open
Row
  kind: \"row\"
  size?: (\"small\" | \"2d\" | \"a \\\"b\\\"\" | null | number)
open
  (kind: \"2d\"): Row
  (kind: string): string
",
    )]);
}

/// A type of a function has the same parts wherever it's written. An object type that can only be called is one too.
#[test]
fn a_function_is_a_type_of_its_own() {
    check(&[
        (
            "export type Row = {
               each: (row: Row, at?: number, ...more: string[]) => void;
               pick: (<T>(from: T) => T) | null;
               close?(): void;
               called: { (text: string): number };
             };",
            "\
export Row type Row
Row
  each: ((row: Row, at?: number, ...more: Array<string>): void)
  pick: ((<T>(from: 'T): 'T) | null)
  close?: ((): void)
  called: ((text: string): number)
",
        ),
        (
            "type Listener = (at: number) => void;
             export function on(call: Listener): () => void {}
             export const beep: Listener = () => {};",
            "\
export beep value beep
export on value on
beep
  (at: number): void
on
  (call: ((at: number): void)): ((): void)
",
        ),
        // One that's called and has a name, or that's called in two ways, is an object.
        (
            "export interface Named { (at: number): void; id: string }
             export interface Twice { (at: number): void; (text: string): string }",
            "\
export Named type Named
export Twice type Twice
Named
  id: string
  (at: number): void
Twice
  (at: number): void
  (text: string): string
",
        ),
    ]);
}

/// "A doc comment may mark a function `@nothrow`" (Language specification → Modules → Binding files, rule 2), wherever an
/// object type declares it. It counts for that one alone, and not for what a field's object can do.
#[test]
fn a_function_of_an_object_type_that_is_marked_nothrow() {
    check(&[
        (
            "export interface Drawer {
               /** @nothrow */
               close(): void;
               open(): void;
               /** @nothrow */
               readonly lift: (by: number) => number;
               push: (by: number) => number;
               /** @nothrow */
               paint?(color: string): number;
               /** @nothrow */
               part(name: string): string;
               part(at: number): number;
               /** @nothrow */
               box: Box;
             }
             type Box = { /** @nothrow */ shut(): void; tip(): void };",
            "\
export Drawer type Drawer
Box
  shut(): void @nothrow
  tip(): void
Drawer
  lift: ((by: number): number @nothrow)
  push: ((by: number): number)
  paint?: ((color: string): number @nothrow)
  box: Box
  close(): void @nothrow
  open(): void
  part(name: string): string @nothrow
  part(at: number): number
",
        ),
        // One that can only be called is a function wherever it goes, and keeps its mark.
        (
            "interface Asked { /** @nothrow */ (id: string): string }
             interface Told { (id: string): string }
             export interface Form { asked: Asked; told: Told }
             export const ask: Asked = (id) => id;
             export const tell: Told = (id) => id;
             /** @nothrow */
             export const say: Told = tell;",
            "\
export Form type Form
export ask value ask
export say value say
export tell value tell
Form
  asked: ((id: string): string @nothrow)
  told: ((id: string): string)
ask
  (id: string): string @nothrow
say
  (id: string): string @nothrow
tell
  (id: string): string
",
        ),
        (
            "export interface Twice { /** @nothrow */ (at: number): void; (text: string): string }",
            "\
export Twice type Twice
Twice
  (at: number): void @nothrow
  (text: string): string
",
        ),
    ]);
}

/// What it gives is its getter's type, whichever of the two comes first.
#[test]
fn a_getter_is_a_field() {
    check(&[(
        "export interface Pen {
           get size(): number;
           get ink(): string; set ink(name: \"red\" | \"blue\");
         }",
        "\
export Pen type Pen
Pen
  size: number
  ink: string
",
    )]);
}

/// It stands where the getter is. One that can only be set has no type to read.
#[test]
fn a_getter_behind_its_setter_is_one_field_with_its_type() {
    check(&[
        (
            "export interface Pen {
               set ink(name: \"red\" | \"blue\"); size: number; get ink(): string;
               set width(to: number | string);
             }",
            "\
export Pen type Pen
Pen
  size: number
  ink: string
  width: unread
",
        ),
        (
            "export class Brush {
               set ink(name: \"red\" | \"blue\") {}
               get ink(): string { return \"\" }
               size: number = 1;
             }",
            "\
export Brush type Brush value `typeof Brush`
Brush
  ink: string
  size: number
`typeof Brush`
  new (): Brush
",
        ),
    ]);
}

/// `asserts it is Row` gives nothing, and `it is Row` says yes or no.
#[test]
fn a_function_that_asserts_something_gives_nothing() {
    check(&[(
        "export interface Row { id: string }
         export function isRow(it: unknown): it is Row { return true; }
         export function assertRow(it: unknown): asserts it is Row {}
         export function assertThere(it: unknown): asserts it {}
         export const check: (it: unknown) => asserts it is Row = assertRow;
         export interface Table { isOpen(): this is Row; assertOpen(): asserts this is Row }",
        "\
export Row type Row
export Table type Table
export assertRow value assertRow
export assertThere value assertThere
export check value check
export isRow value isRow
Row
  id: string
Table
  isOpen(): boolean
  assertOpen(): void
assertRow
  (it: unknown): void
assertThere
  (it: unknown): void
check
  (it: unknown): void
isRow
  (it: unknown): boolean
",
    )]);
}

#[test]
fn an_object_that_holds_many_says_what_they_are() {
    check(&[
        (
            "export interface Rows { length: number; [at: number]: Row }
             export interface Names { [Symbol.iterator](): IterableIterator<string> }
             export interface Both { [at: number]: Row; [Symbol.iterator](): ArrayIterator<Row> }
             interface Row { id: string }",
            "\
export Both type Both
export Names type Names
export Rows type Rows
Both
  items: Row
Names
  items: string
Row
  id: string
Rows
  length: number
  items: Row
",
        ),
        // Any name may be there, beside those that are written.
        (
            "export interface Bag { size: number; [name: string]: unknown }",
            "\
export Bag type Bag
Bag
  size: number
  other names
",
        ),
        // Only that is no object with fields, and it's not the file's own `Record`.
        (
            "export type Points = { [name: string]: number };
             export function send(points: Points, all: { [name: string]: Record }): void {}
             export type Record = { id: string };",
            "\
export Points type {[name]: number}
export Record type Record
export send value send
Record
  id: string
send
  (points: {[name]: number}, all: {[name]: Record}): void
",
        ),
    ]);
}
