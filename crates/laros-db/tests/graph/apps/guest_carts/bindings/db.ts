import { drizzle, type PostgresJsDatabase } from "drizzle-orm/postgres-js";
import { sql } from "drizzle-orm";

export type Database = PostgresJsDatabase;
export type UserRow = { id: string; name: string };
export type CartRow = { id: string; items: { product: string; quantity: number }[] };

const rows = async <T>(db: Database, query: ReturnType<typeof sql>): Promise<T[]> => (await db.execute(query)) as unknown as T[];

export function connect(url: string): Database {
  return drizzle(url);
}
export async function userById(db: Database, id: string): Promise<UserRow | undefined> {
  return (await rows<UserRow>(db, sql`select id, name from users where id = ${id}`))[0];
}
export async function ownersCart(db: Database, owner: string): Promise<CartRow | undefined> {
  return (await rows<CartRow>(db, sql`select id, items from carts where owner = ${owner}`))[0];
}
export async function guestsCart(db: Database, id: string): Promise<CartRow | undefined> {
  return (await rows<CartRow>(db, sql`select id, items from carts where id = ${id} and owner is null`))[0];
}
