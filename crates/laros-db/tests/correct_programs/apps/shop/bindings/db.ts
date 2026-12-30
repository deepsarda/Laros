import { drizzle, type PostgresJsDatabase } from "drizzle-orm/postgres-js";
import { sql } from "drizzle-orm";

export type Database = PostgresJsDatabase;
export type UserRow = { id: string; name: string; email: string; passwordHash: string };
export type Money = { minor: number; currency: string };
export type ProductRow = { id: string; name: string; price: Money; was: Money | null; category: string; light: string; tags: string[]; left: number };
export type LineRow = { product: string; name: string; price: Money; count: number };
export type OrderRow = { id: string; customer: string; lines: LineRow[]; status: StatusRow };
export type StatusRow = { $: string; at?: string; parcel?: string };
export type NewLine = { product: string; count: number; price: Money };

const rows = async <T>(db: Database, query: ReturnType<typeof sql>): Promise<T[]> => (await db.execute(query)) as unknown as T[];

export function connect(url: string): Database {
  return drizzle(url);
}
export async function userById(db: Database, id: string): Promise<UserRow | undefined> {
  return (await rows<UserRow>(db, sql`select * from users where id = ${id}`))[0];
}
export async function userByEmail(db: Database, email: string): Promise<UserRow | undefined> {
  return (await rows<UserRow>(db, sql`select * from users where email = lower(${email})`))[0];
}
export async function roleOf(db: Database, id: string): Promise<string | null> {
  return (await rows<{ role: string }>(db, sql`select role from users where id = ${id}`))[0]?.role ?? null;
}
export async function productRows(db: Database, id: string | null): Promise<ProductRow[]> {
  return rows(db, sql`select * from products where ${id}::text is null or id = ${id}`);
}
export async function takeFromStock(db: Database, id: string, count: number): Promise<boolean> {
  return (await rows(db, sql`update products set "left" = "left" - ${count} where id = ${id} and "left" >= ${count} returning id`)).length > 0;
}
export async function insertOrder(db: Database, owner: string, id: string, lines: NewLine[]): Promise<OrderRow> {
  await db.execute(sql`insert into orders (id, customer, lines) values (${id}, ${owner}, ${JSON.stringify(lines)}) on conflict do nothing`);
  return (await orderById(db, owner, id))!;
}
export async function ordersOf(db: Database, owner: string): Promise<OrderRow[]> {
  return rows(db, sql`select * from orders where customer = ${owner} order by id desc`);
}
export async function orderById(db: Database, owner: string, id: string): Promise<OrderRow | undefined> {
  return (await rows<OrderRow>(db, sql`select * from orders where customer = ${owner} and id = ${id}`))[0];
}
export async function setPaid(db: Database, owner: string, id: string): Promise<void> {
  await db.execute(sql`update orders set status = jsonb_build_object('$', 'Paid', 'at', now()) where customer = ${owner} and id = ${id}`);
}
