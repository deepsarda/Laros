// What the classes of `refusals.ts` extend: the error of a whole shop, and a list in pages. The two files import from
// each other. Nothing here runs: the tests only read the types.
import { Right } from "./refusals";

export class ShopError extends Error {
  readonly status: number = 500;
  constructor(readonly code: string, public detail?: string, private secret: string = "") {
    super(code);
  }
  explain(): string { return this.code + this.secret; }
  again(): this { return this; }
  protected log(): void {}
}

export class LateError extends ShopError { days: number = 1; }
export class Traced extends traced(ShopError) { trace: string = ""; }

export interface Both<A, B> { left: A; right: B }
export class Pages<T> {
  items: T[] = [];
  constructor(first: T) { this.items.push(first); }
  first(): T | undefined { return this.items[0]; }
  add(...items: T[]): void { this.items.push(...items); }
  [Symbol.iterator](): IterableIterator<T> { return this.items.values(); }
  beside<U>(other: U): Both<T, U> { throw other; }
}

export interface Named { name: string; print(): string }
export interface Bag { id: string; [more: string]: unknown }

export class Left extends Right { here: string = ""; }
