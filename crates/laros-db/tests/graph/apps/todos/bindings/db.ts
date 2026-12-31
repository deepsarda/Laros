import { drizzle, type PostgresJsDatabase } from "drizzle-orm/postgres-js";
import { sql } from "drizzle-orm";

export type Database = PostgresJsDatabase;
export type UserRow = { id: string; name: string };
export type TodoRow = { id: string; title: string; done: boolean };

const rows = async <T>(db: Database, query: ReturnType<typeof sql>): Promise<T[]> => (await db.execute(query)) as unknown as T[];

export function connect(url: string): Database {
  return drizzle(url);
}
export async function userById(db: Database, id: string): Promise<UserRow | undefined> {
  return (await rows<UserRow>(db, sql`select id, name from users where id = ${id}`))[0];
}
export async function todosOf(db: Database, owner: string): Promise<TodoRow[]> {
  return rows(db, sql`select id, title, done from todos where owner = ${owner} order by added`);
}
