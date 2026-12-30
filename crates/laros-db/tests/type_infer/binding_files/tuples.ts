// Functions that give and take several values at once. Nothing here runs: the tests only read the types.
export interface Bucket { name: string; region: string }
export function createBucket(name: string): [Bucket, unknown] { throw name; }
export async function counted(word: string): Promise<[string, number]> { return [word, 1]; }
export function named(): [title: string, count: number, note?: string] { return ["tea", 1]; }
export function maybe(): readonly [string, number] | null { return null; }
export function many(): [string, number][] { return []; }
export function first(): { pair: [string, number] } { return { pair: ["tea", 1] }; }
export function nested(): [[string, number], boolean] { return [["tea", 1], true]; }
export function put(it: [string, number]): void {}

export type Entry<K, V> = [key: K, value: V];
export function entry(): Entry<string, number> { return ["tea", 1]; }
export function marked<T>(it: T): [T, boolean] { return [it, true]; }

export function step(): ["free" | "paid", number] { return ["free", 1]; }

export function words(): [string, string, string] { return ["a", "b", "c"]; }

enum Kind { Book }
export function some(): [string, ...number[]] { return ["a", 1]; }
export function none(): [] { return []; }
export function kinds(): [Kind, Kind] { return [0, 0]; }
export function timed(): [number, boolean, Kind] { return [1, true, 0]; }

export function rows(): Promise<[id: string, done: boolean | null][]> { throw 1; }
