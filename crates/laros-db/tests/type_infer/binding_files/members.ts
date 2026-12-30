// Types with the fields of several others. Nothing here runs: the tests only read the types.
import type { Address } from "./people";

export interface User { name: string; role?: string }
export class Shape { area(): number { return 1; } }
export type Member = User & { role: string; joined: Date };
export type Placed = User & Address;
export type Tagged<T> = { value: T } & { tag: string };
export type Tree = { name: string } & { children: Tree[] };
export type Failed = Error & { code: string };
export type Drawn = Shape & { hue: string };
export interface Boss extends Member { reports: number }

export function aged(): User & { age: number } { throw 1; }
export function all(): Promise<(User & { age: number })[]> { throw 1; }
export function put(it: User & { age: number }): void {}
export function greet(it: User): string { return it.name; }

export type UserId = string & { __brand: "user" };
export type Known = User & { [key: string]: number };
export type Loose<T> = T & { extra: number };
