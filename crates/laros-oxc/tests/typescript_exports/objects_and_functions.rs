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
