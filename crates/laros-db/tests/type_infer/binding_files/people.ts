// The types of people and pages. This file and `store.ts` import from each other.
import type { CustomerRow } from "./store.ts";

export interface Address {
  street: string;
  city: string;
  of: CustomerRow;
}

export interface Page<Item, Next = string | null> {
  items: Item[];
  next: Next;
}

export function nameOf(customer: CustomerRow): string {
  return customer.name;
}
