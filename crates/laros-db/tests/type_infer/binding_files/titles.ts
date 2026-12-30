// Functions that give a promise of their value, and places for one. Nothing here runs: the tests only read the types.
export type Load = (at: number) => Promise<string>;
export interface Shelf { load: Load; find(at: number): Promise<string> }

export function title(at: number): string { return ""; }
export async function load(at: number): Promise<string> { return ""; }
export const first: Load = load;
export async function rename(at: number, title: string): Promise<number> { return at; }
/** @nothrow */
export async function calm(at: number): Promise<string> { return ""; }

export function each(write: (at: number) => string): void {}
export function eachLater(write: (at: number) => Promise<string>): void {}
export function eachOfBoth(write: (at: number) => Promise<string> | string): void {}
export function eachOfAny(write: (at: number) => any): void {}
export function visit(seen: (at: number) => void): void {}
export function draw(options: { title?: (at: number) => string; later?: Load }): void {}
