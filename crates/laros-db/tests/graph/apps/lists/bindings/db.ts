import { drizzle, type PostgresJsDatabase } from "drizzle-orm/postgres-js";
import { sql } from "drizzle-orm";

export type Database = PostgresJsDatabase;
export type ListRow = { id: string; name: string };

export function connect(url: string): Database {
  return drizzle(url);
}
export async function childrenIn(db: Database, parent: string): Promise<ListRow[]> {
  return (await db.execute(sql`select id, name from lists where parent = ${parent} order by name`)) as unknown as ListRow[];
}
export async function archiveIn(db: Database, id: string): Promise<void> {
  await db.execute(sql`update lists set archived = true where id = ${id}`);
}
