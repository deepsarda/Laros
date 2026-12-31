import { and, desc, eq } from "drizzle-orm";
import { drizzle, type NodePgDatabase } from "drizzle-orm/node-postgres";
import { pgTable, text, timestamp } from "drizzle-orm/pg-core";

const people = pgTable("people", { id: text().primaryKey(), name: text().notNull(), email: text().notNull().unique(), passwordHash: text().notNull() });
const rooms = pgTable("rooms", { id: text().notNull(), person: text().notNull(), name: text().notNull() });
const messages = pgTable("messages", { id: text().primaryKey(), room: text().notNull(), by: text().notNull(), text: text().notNull(), sent: timestamp().defaultNow() });

export type Database = NodePgDatabase;
export type PersonRow = { id: string; name: string; email: string; passwordHash: string };
export type RoomRow = { id: string; name: string };
export type MessageRow = { id: string; room: string; by: unknown; text: string; sent: Date | null };
export type NewMessage = { id: string; room: string; by: string; text: string };

export const connect = (url: string): Database => drizzle(url);
export async function personByEmail(db: Database, email: string): Promise<PersonRow | undefined> {
  return (await db.select().from(people).where(eq(people.email, email.toLowerCase())))[0];
}
export async function roomsOf(db: Database, person: string): Promise<RoomRow[]> {
  return db.select().from(rooms).where(eq(rooms.person, person));
}
export async function isIn(db: Database, person: string, room: string): Promise<boolean> {
  return (await db.select().from(rooms).where(and(eq(rooms.person, person), eq(rooms.id, room)))).length > 0;
}
/** The latest messages of a room, the oldest of them first. */
export async function messagesIn(db: Database, room: string, limit: number): Promise<MessageRow[]> {
  const latest = await db.select().from(messages).where(eq(messages.room, room)).orderBy(desc(messages.sent)).limit(limit);
  return latest.reverse().map((m) => ({ ...m, by: JSON.parse(m.by) }));
}
export async function addMessage(db: Database, message: NewMessage): Promise<void> {
  await db.insert(messages).values(message).onConflictDoNothing();
}
