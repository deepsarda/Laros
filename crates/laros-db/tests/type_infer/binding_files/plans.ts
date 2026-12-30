// The plans of a shop as texts, as a database's library often types them. Nothing here runs: the tests only read the
// types.
export type Plan = "Free" | "Paid";
export interface PlanRow { id: string; plan: Plan }
export interface OldRow { id: string; plan: "Free" | "Gone" }
export interface ShortRow { id: string; plan: "free" | "paid" }

export async function plan(): Promise<Plan> { return "Free"; }
export async function plans(): Promise<Plan[]> { return []; }
export async function lastPlan(): Promise<Plan | null> { return null; }
export async function first(): Promise<"Free"> { return "Free"; }
export async function short(): Promise<"free" | "paid"> { return "free"; }
export async function shortPlans(): Promise<("free" | "paid")[]> { return []; }
export async function shortRow(): Promise<ShortRow> { return { id: "1", plan: "free" }; }
export async function rows(): Promise<PlanRow[]> { return []; }
export async function currency(): Promise<"INR" | "USD"> { return "INR"; }

export async function oldPlan(): Promise<"Free" | "Gone"> { return "Free"; }
export async function oldRows(): Promise<OldRow[]> { return []; }
export async function planOrYears(): Promise<Plan | number> { return 1; }

export function pay(plan: Plan): void {}
export function payAll(plans: Plan[]): void {}
export function payMaybe(plan?: Plan): void {}
export function payShort(plan: "free" | "paid"): void {}
export function buy(row: PlanRow): void {}
export function charge(it: { id: string; plan?: Plan }): void {}
export function choose(pick: (at: number) => Plan): void {}
export function byName(plans: { [name: string]: Plan }): void {}
export function note(plan: string): void {}
