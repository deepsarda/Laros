// A library that listens, which hands out functions, and that somebody wrapped. Nothing here runs: the tests only read
// the types.
export interface Socket {
  on(event: string, run: () => void): () => void;
  close(): void;
  stop: () => void;
  later(): Promise<string>;
}
export interface Door { shut: () => void; name: string }

export function door(): Door { throw 1; }
export function slug(from: string): string { return from; }
export function isLong(from: string): boolean { return true; }
export function beep(): void {}
export async function load(from: string): Promise<string> { return from; }
/** @nothrow */
export function quiet(from: string): string { return from; }
/** @nothrow */
export function hush(): void {}

export function each(write: (from: string) => string): void {}
export function run(work: () => void): void {}
export function using(work: (next: () => void) => void): void {}
