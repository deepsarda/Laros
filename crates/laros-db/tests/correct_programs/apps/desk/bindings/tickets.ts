import { createClient } from "@libsql/client";

/** @nothrow */
const key = (id: string): string => id.trim();

export async function all(url: string, open: boolean): Promise<string[]> {
  const found = await createClient({ url }).execute({ sql: "select json from tickets where (? = 0 or closed = 0) order by id", args: [open ? 1 : 0] });
  return found.rows.map((r) => String(r.json));
}
export async function one(url: string, id: string): Promise<string | null> {
  const found = await createClient({ url }).execute({ sql: "select json from tickets where id = ?", args: [key(id)] });
  return found.rows.length > 0 ? String(found.rows[0].json) : null;
}
export async function put(url: string, id: string, json: string): Promise<void> {
  await createClient({ url }).execute({ sql: "insert into tickets (id, json) values (?, ?) on conflict (id) do update set json = excluded.json", args: [key(id), json] });
}
