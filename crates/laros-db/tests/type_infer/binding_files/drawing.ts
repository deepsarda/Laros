// A small drawing library: types that are texts, that extend others, that are called, and that hold many. Nothing here
// runs: the tests only read the types.
import Chart from "chart-kit";
import type { Address } from "./people";

export type Size = "small" | "extra-large" | "extra_large" | "2d";
export type Step = "pen.down" | "line_to" | "penUp" | "USD" | "+1" | "unlisted" | "";
export type Width = "thin" | "auto" | number;

export function lastSize(): Size { return "2d"; }
export function draw(size: Size): void {}
export function drawAll(sizes: Size[]): void {}
export function frame(options: { size: Size; done?: (at: number) => void }): void {}

export interface Named { id: string; name: string }
export interface Shape<T> {
  id: string;
  value: T;
  tags: T[];
  put(value: T): void;
  copy(): this;
}
export interface Circle extends Shape<number>, Named {
  radius: number;
  get fill(): Named;
  set fill(name: string);
}
export interface Label extends Shape<string> { value: "a" | "b" }
export interface Pair<First, Second> { first: First; second: Second }
export interface Turned<A, B> extends Pair<B, A> { third: A }
export type Point = { x: number; y: number };
export interface Dot extends Point { ink: string }

export function named(it: Named): void {}
export function counted(it: Shape<number>): void {}
export function round(it: Circle): void {}
// It has all of a `Shape` but `copy`.
export interface Half { id: string; value: number; tags: number[]; put(value: number): void }
export function whole(it: Shape<number>): void {}

// The parents of these aren't in this file, and the browser's aren't in any.
export interface Shop extends Address { floor: number }
export interface Ground extends Chart { depth: number }
export interface Stage extends HTMLDivElement { width: number }
export interface Words extends Array<string> { count: number }
export function near(it: Address): void {}
export function plot(it: Chart): void {}

// TypeScript refuses these three.
export interface Loop extends Loop { knot: string }
export interface Egg extends Hen { shell: string }
export interface Hen extends Egg { wings: number }

export interface Listener { (at: number, by: Named): void }
export interface Writer { show: (at: number) => string }
export function on(event: "pick" | "drop", call: (at: number, by: Named) => void): () => void { return () => {}; }
export function listen(call: Listener): void {}
export function each(write: (at: number) => string): void {}
export function sized(choose: (at: number) => Size): void {}
export function asked(answer: (at: number) => Promise<boolean> | boolean): void {}
export function later(call: (at?: number) => void): void {}
export const beep: Listener = () => {};
export function roman(at: number): string { return ""; }
export function letters(from: string): string { return ""; }
export function spoken(at: number, language?: string): string { return ""; }
export function either(text: string): number;
export function either(at: number): string;
export function either(from: any): any { return from; }
export function itself<T>(it: T): T { return it; }
export interface Clock { at: number }
export const Clock: { new (at: number): Clock } = Date as any;
export function wind(kind: new (at: number) => Clock): void {}

export function pen(kind: "2d", width: number): Circle;
export function pen(kind: "webgl", width: number): Named;
export function pen(kind: string, width: number): any { throw kind; }
export function open(kind: "2d"): Circle;
export function open(kind: string): Named;
export function open(kind: string): any { throw kind; }

export interface Circles {
  length: number;
  item(at: number): Circle;
  [index: number]: Circle;
  [Symbol.iterator](): ArrayIterator<Circle>;
}
export interface Names { [Symbol.iterator](): IterableIterator<string> }
export interface Bag { size: number; [name: string]: unknown }
export function circles(): Circles { throw 1; }
export function names(): Names { throw 1; }
export function pack(bag: Bag): void {}
export function tagged(tags: { [name: string]: string }): void {}

// Objects with any names, and nothing else.
export type Points = { [name: string]: number };
export interface Colours { [name: string]: string }
export interface Style { size: Size; colours?: Colours }
export function points(): Points { return {}; }
export function totals(): { [name: string]: { [name: string]: number } } { return {}; }
export function colours(): Colours { return {}; }
export function send(points: Points): void {}
export function make(style: Style): void {}
