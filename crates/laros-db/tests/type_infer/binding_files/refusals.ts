// The classes of a shop: why it refuses something, and a few others, each with its types written out. Nothing here runs:
// the tests only read the types.
import Chart from "chart-kit";
import * as base from "./base";
import { type Bag, LateError, Left, Pages, ShopError, Traced, type Named } from "./base";

export class PayError extends Error { kind: string = "card"; }

export class SlugTaken extends Error {
  #tries = 1;
  private cache = new Map();
  protected level = 3;
  static seen: number = 0;
  static of(slug: string): SlugTaken { return new SlugTaken(slug); }
  readonly slug: string;
  note?: string;
  constructor(slug: string) {
    super("taken");
    this.slug = slug;
  }
  get upper(): string { return this.slug.toUpperCase(); }
  set upper(text: string) {}
  retry = async (times: number): Promise<string> => this.slug + times;
  free(): Promise<string[]> { throw this; }
  /** @nothrow */
  size(): number { return this.slug.length; }
  part(name: string): string;
  part(at: number): number;
  part(which: any): any { return which; }
}
export class OldSlug extends SlugTaken { year: number = 1999; }

export class OutOfStock extends ShopError { left: number = 0; }
export class Returned extends base.ShopError { detail: string = "back"; }
export class Lost extends LateError { place: string = ""; }
export class Retried extends Traced { times: number = 1; }
export class Shelf extends Pages<string> { place: string = ""; }
export class Rows<Item> extends Pages<Item[]> { widest!: Item; }
export class Sales extends Chart { year: number = 2026; }
export interface Printed extends Named { size: number }
export interface Luggage extends Bag { label: string }
export class Right extends Left { there: string = ""; }
export class Mixed extends mix(ShopError) { own: string = ""; }

export abstract class Figure { name: string = ""; abstract area(): number; }
export class Square extends Figure {
  constructor(public side: number) { super(); }
  area(): number { return this.side * this.side; }
}
export class Ticket {
  id: string = "";
  private constructor() {}
  static make(): Ticket { return new Ticket(); }
}
export class Span {
  days: number = 1;
  constructor(text: string);
  constructor(from: number, to: number);
  constructor(from: any, to?: any) {}
}
export class Timer {
  /** @nothrow */
  read = (): number => 1;
  /** @nothrow */
  readonly label = (): string => "";
  /** @nothrow */
  isDone: () => boolean = () => true;
  stop = (): number => 1;
}
export default class Cart {
  total(): number { return 0; }
  join(other: Cart): Cart { return other; }
}

export function find(id: string): PayError | SlugTaken { throw id; }
export function report(taken: SlugTaken): void {}
export function log(error: ShopError): void {}
export function area(figure: Figure): number { return figure.area(); }
