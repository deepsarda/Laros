// The queries of a small shop, with their types written out. Nothing here runs: the tests only read the types.
import Chart from "chart-kit";
import type { Address, Page } from "./people";

export interface Database {
  readonly url: string;
  count(table: string): Promise<number>;
}

export type Amount = { minor: number; currency: string };
export type StateRow = { $: string; parcel?: string };
export type LineRow = { product: string; count: number };

export interface CustomerRow {
  id: string;
  name: string;
  email: string | null;
  joined: Date;
  credit: Amount;
  balance: number;
  visits?: number;
  home?: Address;
}

export type OrderRow = {
  id: string;
  plan: string;
  state: StateRow;
  lines: LineRow[];
};

export function connect(url: string): Database {
  return { url, count: async () => 0 };
}

export async function customers(db: Database): Promise<CustomerRow[]> {
  return [];
}

export async function customer(db: Database, id: string): Promise<CustomerRow | undefined> {
  return undefined;
}

export async function orders(db: Database): Promise<OrderRow[]> {
  return [];
}

export const addOrder = async (db: Database, customer: string, lines: LineRow[], note?: string): Promise<string> => {
  return customer + (note ?? "") + lines.length;
};

export async function setCredit(db: Database, customer: string, credit: Amount): Promise<void> {}

/**
 * The words of a title with a dash between them.
 * @nothrow
 */
export function slug(title: string): string {
  return title.split(" ").join("-");
}

export function shout(title: string): string {
  return title.toUpperCase();
}

export const limit: number = 20;

export default function total(rows: OrderRow[]): number {
  return rows.length;
}

export function addressOf(customer: string): Address | null {
  return null;
}

export function pageOf(size: number): Page<CustomerRow> {
  return { items: [], next: null };
}

export function sizeOf(chart: Chart): Chart.Size {
  return chart.size();
}

// What the table itself is, only TypeScript knows. No Laros file imports it.
export const table = Object.freeze({ name: "customers" });
