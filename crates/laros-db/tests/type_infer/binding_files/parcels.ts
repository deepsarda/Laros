// The parcels of a shop. A project easily has a type with the name of a case here: `Small`, `User`, `Link` or `Box`.
// Nothing here runs: the tests only read the types.
export type Size = "small" | "large";
export type Sender = "user" | "shop";
export type Look = "link" | "list" | "url" | "duration";
export interface Box { width: number }
export interface Tube { radius: number }
export type Parcel = Box | Tube;
export interface Named { name: string }

export function lastSize(): Size { return "small"; }
export function pack(size: Size): void {}
export function packAll(sizes: Size[]): void {}
export function sized(choose: (at: number) => Size): void {}
export function label(style: { size: Size; look?: Look }): void {}
export function show(look: Look): void {}
export function send(from: Sender, by: Named): void {}
export function orSmall<T>(it: T): T | "small" { return it; }
