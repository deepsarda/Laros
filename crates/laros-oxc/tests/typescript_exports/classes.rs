//! A class, "read by what other code can use: its public fields, methods and getters, its constructor, and the class that
//! it extends" (Compiler → 11. Type checking → At a package's and a binding file's boundary). It's two types: that of its
//! objects, and that of the class itself, which makes them.

use super::check;

#[test]
fn the_fields_of_a_class_and_those_that_its_constructor_declares() {
    check(&[(
        "export class SlugTaken {
           readonly slug: string; note?: string; at!: Date; \"in-use\": boolean = true;
           constructor(slug: string, readonly code: number = 1, public detail?: string, left?: number) {}
         }",
        "\
export SlugTaken type SlugTaken value `typeof SlugTaken`
SlugTaken
  slug: string
  note?: string
  at: Date
  in-use: boolean
  code: number
  detail?: string
`typeof SlugTaken`
  new (slug: string, code?: number, detail?: string, left?: number): SlugTaken
",
    )]);
}

/// "What's `private`, `protected` or a `#name` isn't there for Laros, so it needs none": no type.
#[test]
fn what_only_the_class_itself_can_use_is_left_out() {
    check(&[(
        "interface Db { url: string }
         export class Store {
           #tries = load(); private cache = new Map(); protected level = load();
           constructor(private db: Db, protected name: string) {}
           #count() { return 1 }
           private read() { return this.#tries }
           protected get size() { return 1 }
           private static made = load();
           public open(): void {}
         }",
        "\
export Store type Store value `typeof Store`
Db
  url: string
Store
  open(): void
`typeof Store`
  new (db: Db, name: string): Store
",
    )]);
}

/// "A getter is a field." A field that holds a function has that function's type.
#[test]
fn the_methods_of_a_class() {
    check(&[(
        "export class Pen {
           get ink(): string { return \"\" }
           set ink(name: \"red\" | \"blue\") {}
           draw<T>(it: T, ...more: T[]): this { return this }
           /** @nothrow */
           size(): number { return 1 }
           clean = async (): Promise<void> => {};
           lift = function (by?: number): void {};
           show: (at: number) => void = (at) => {};
           [Symbol.iterator](): IterableIterator<string> { throw 1 }
         }",
        "\
export Pen type Pen value `typeof Pen`
Pen
  ink: string
  clean: ((): Promise<void>)
  lift: ((by?: number): void)
  show: ((at: number): void)
  draw<T>(it: 'T, ...more: Array<'T>): this
  size(): number @nothrow
  items: string
`typeof Pen`
  new (): Pen
",
    )]);
}

/// "A doc comment may mark a function `@nothrow`" (Language specification → Modules → Binding files, rule 2), also one
/// that a field holds. It counts for that one alone.
#[test]
fn a_method_and_a_function_in_a_field_that_are_marked_nothrow() {
    check(&[(
        "type Check = () => boolean;
         export class Timer {
           /** @nothrow */
           now(): number { return 1 }
           /** @nothrow */
           read = (): number => 1;
           stop = (): number => 1;
           /** @nothrow */
           readonly label = function (): string { return \"\" };
           /** @nothrow */
           isDone: () => boolean = () => true;
           /** @nothrow */
           isLate?: Check;
           isOpen: Check = () => true;
           isOver: () => boolean = () => true;
           /** @nothrow */
           static made = (): Timer => new Timer();
           wait(): void {}
         }",
        "\
export Timer type Timer value `typeof Timer`
Timer
  read: ((): number @nothrow)
  stop: ((): number)
  label: ((): string @nothrow)
  isDone: ((): boolean @nothrow)
  isLate?: ((): boolean @nothrow)
  isOpen: ((): boolean)
  isOver: ((): boolean)
  now(): number @nothrow
  wait(): void
`typeof Timer`
  made: ((): Timer @nothrow)
  new (): Timer
",
    )]);
}

/// The last form has the code, and isn't one that others can call.
#[test]
fn an_overloaded_method_or_constructor_has_the_forms_without_code() {
    check(&[(
        "export class Span {
           constructor(text: string);
           constructor(from: number, to: number);
           constructor(from: any, to?: any) {}
           part(name: string): string;
           part(at: number): number;
           part(which: any): any { return which }
         }",
        "\
export Span type Span value `typeof Span`
Span
  part(name: string): string
  part(at: number): number
`typeof Span`
  new (text: string): Span
  new (from: number, to: number): Span
",
    )]);
}

#[test]
fn a_static_member_is_one_of_the_class_itself() {
    check(&[(
        "export class Ticket {
           static made: number = 0;
           static { Ticket.made = 1 }
           static of(id: string): Ticket { return new Ticket() }
           id: string = \"\";
         }",
        "\
export Ticket type Ticket value `typeof Ticket`
Ticket
  id: string
`typeof Ticket`
  made: number
  of(id: string): Ticket
  new (): Ticket
",
    )]);
}

/// What's on the class above may be on this one too, and isn't read, so `typeof OldSlug` extends something unread.
#[test]
fn a_class_without_a_constructor_is_made_as_the_one_above_it() {
    check(&[
        (
            "class SlugTaken { constructor(slug: string, readonly code?: number) {} }
             class Middle extends SlugTaken { }
             export class OldSlug extends Middle { year: number = 1 }",
            "\
export OldSlug type OldSlug value `typeof OldSlug`
Middle
  extends SlugTaken
OldSlug
  extends Middle
  year: number
SlugTaken
  code?: number
`typeof OldSlug`
  extends unread
  new (slug: string, code?: number): OldSlug
",
        ),
        // With what the class above is given.
        (
            "class Pages<T> { constructor(first: T) {} }
             export class Rows<Item> extends Pages<Item[]> {}",
            "\
export Rows type Rows<unknown> value `typeof Rows`
Pages<T>
Rows<Item>
  extends Pages<Array<'Item>>
`typeof Rows`
  extends unread
  new <Item>(first: Array<'Item>): Rows<'Item>
",
        ),
        // JavaScript's own takes a message and options.
        (
            "export class PayError extends Error {}",
            "\
export PayError type PayError value `typeof PayError`
PayError
  extends Error
`typeof PayError`
  extends unread
  new (message?: string, options?: unknown): PayError
",
        ),
        // What that of another file or a package takes isn't in this file.
        (
            "import { ShopError } from \"./base\";
             import * as pg from \"pg\";
             export class OutOfStock extends ShopError {}
             export class Client extends pg.Client {}",
            "\
export Client type Client value `typeof Client`
export OutOfStock type OutOfStock value `typeof OutOfStock`
Client
  extends \"pg\".Client
OutOfStock
  extends \"./base\".ShopError
`typeof Client`
  extends unread
  new (...values: unread): Client
`typeof OutOfStock`
  extends unread
  new (...values: unread): OutOfStock
",
        ),
    ]);
}

/// "An abstract class, or one with no public constructor, can't be called."
#[test]
fn a_class_that_others_cannot_make_an_object_of() {
    check(&[(
        "export abstract class Figure { constructor(name: string) {} abstract area(): number }
         export class Ticket { private constructor() {} }
         export class Seat { protected constructor(row: number) {} }",
        "\
export Figure type Figure value `typeof Figure`
export Seat type Seat value `typeof Seat`
export Ticket type Ticket value `typeof Ticket`
Figure
  area(): number
Seat
Ticket
`typeof Figure`
`typeof Seat`
`typeof Ticket`
",
    )]);
}

#[test]
fn a_class_that_is_the_default_export() {
    check(&[
        // Its own code calls it by its name.
        (
            "export default class Cart { join(other: Cart): Cart { return other } }",
            "\
export default type Cart value `typeof Cart`
Cart
  join(other: Cart): Cart
`typeof Cart`
  new (): Cart
",
        ),
        (
            "export default class { total(): number { return 1 } }",
            "\
export default type default value `typeof default`
default
  total(): number
`typeof default`
  new (): default
",
        ),
    ]);
}

/// A type that's missing is missing at the place where it goes, and counts there.
#[test]
fn a_class_without_written_types() {
    check(&[(
        "export class Draft {
           tags = [];
           constructor(readonly rows, by: number) {}
           say(text) { return text }
           get size() { return 1 }
         }",
        "\
export Draft type Draft value `typeof Draft`
Draft
  tags: worked-out()
  size: worked-out()
  rows: worked-out()
  say(text: worked-out()): worked-out()
`typeof Draft`
  new (rows: worked-out(), by: number): Draft
",
    )]);
}

/// TypeScript refuses these. Reading them comes to an end.
#[test]
fn a_class_that_extends_itself() {
    check(&[(
        "export class Loop extends Loop { a: string = \"\" }
         export class Egg extends Hen {}
         class Hen extends Egg {}",
        "\
export Egg type Egg value `typeof Egg`
export Loop type Loop value `typeof Loop`
Egg
  extends Hen
Hen
  extends Egg
Loop
  extends Loop
  a: string
`typeof Egg`
  extends unread
  new (...values: unread): Egg
`typeof Loop`
  extends unread
  new (...values: unread): Loop
",
    )]);
}
