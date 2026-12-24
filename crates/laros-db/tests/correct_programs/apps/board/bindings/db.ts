import postgres from "postgres";

export type Database = postgres.Sql;
export type CardRow = { id: string; column: string; title: string; notes: string; labels: string[]; due: string | null };
export type ColumnRow = { id: string; name: string; limit: number | null };

export const connect = (url: string): Database => postgres(url);
export const allCards = (sql: Database): Promise<CardRow[]> => sql`select * from cards`;
export const allColumns = (sql: Database): Promise<ColumnRow[]> => sql`select * from columns`;
export async function save(sql: Database, id: string, change: string): Promise<void> {
  await sql`insert into changes values (${id}, ${change}) on conflict do nothing`;
}
