import { drizzle, type PostgresJsDatabase } from "drizzle-orm/postgres-js";
import { sql } from "drizzle-orm";

export type Database = PostgresJsDatabase;
export type UserRow = { id: string; name: string };
export type EmailRow = { id: string; subject: string };

const rows = async <T>(db: Database, query: ReturnType<typeof sql>): Promise<T[]> => (await db.execute(query)) as unknown as T[];

export function connect(url: string): Database {
  return drizzle(url);
}
export async function userById(db: Database, id: string): Promise<UserRow | undefined> {
  return (await rows<UserRow>(db, sql`select id, name from users where id = ${id}`))[0];
}
export async function emailOf(db: Database, owner: string, id: string): Promise<EmailRow> {
  return (await rows<EmailRow>(db, sql`select id, subject from emails where owner = ${owner} and id = ${id}`))[0]!;
}
