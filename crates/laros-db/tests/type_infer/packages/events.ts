// What a payment service and a chat hand over: objects that say in one field which of them they are.
// Nothing here runs: the tests only read the types.
export type Event = { type: "payment.done"; amount: number } | { type: "payment.failed"; why: string };

export interface CheckoutPaidEvent { id: string; object: "event"; type: "checkout.session.completed"; total: number }
export interface CheckoutExpiredEvent { id: string; object: "event"; type: "checkout.session.expired"; reason: string }
export type StripeEvent = CheckoutPaidEvent | CheckoutExpiredEvent;

export interface SystemMessage { role: "system"; content: string; metadata?: { [key: string]: string } }
export interface UserMessage { role: "user"; content: string; name?: string }
export type Message = SystemMessage | UserMessage;
export function send(messages: Message[]): void {}

// What's asked is a text, or a list of parts.
export interface TextPart { type: "text"; text: string }
export interface ImagePart { type: "image_url"; image_url: { url: string } }
export interface Question { by: string; content: string | (TextPart | ImagePart)[] }

// Only one of them has a `kind`.
export interface Card { kind: "credit"; digits: string }
export interface Cash { amount: number }
export type Means = Card | Cash;

// Both texts would give the name `ByAir`.
export interface Plane { way: "by.air"; seats: number }
export interface Balloon { way: "by_air"; height: number }
export type Flight = Plane | Balloon;

// The library has a `Link` too.
export type Block = { type: "link"; url: string } | { type: "text"; text: string };

// One that may be missing.
export type Stamp = { kind: "round"; size: number } | { kind: "flat"; side: number } | null;
export function press(stamp: Stamp): void {}

// A tool may leave its `type` out.
export interface CustomTool { type?: "custom"; name: string }
export interface SearchTool { type: "search"; url: string }
export type Tool = CustomTool | SearchTool;

// Two fields say which one it is.
export type Sign = { kind: "circle"; color: "red"; r: number } | { kind: "square"; color: "blue"; side: number };
