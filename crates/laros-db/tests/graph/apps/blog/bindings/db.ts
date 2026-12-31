import { drizzle, type PostgresJsDatabase } from "drizzle-orm/postgres-js";
import { sql } from "drizzle-orm";

export type Database = PostgresJsDatabase;
export type PostRow = { slug: string; title: string; author: { id: string; name: string; email: string } };

export function connect(url: string): Database {
  return drizzle(url);
}
export async function postWith(db: Database, slug: string): Promise<PostRow> {
  const found = await db.execute(sql`select p.slug, p.title, json_build_object('id', u.id, 'name', u.name, 'email', u.email) as author from posts p join users u on u.id = p.author where p.slug = ${slug}`);
  return (found as unknown as PostRow[])[0]!;
}
