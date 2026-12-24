import { pgTable, text, timestamp } from "drizzle-orm/pg-core";

export const rooms = pgTable("rooms", { id: text().notNull(), person: text().notNull(), name: text().notNull() });
export const messages = pgTable("messages", { id: text().primaryKey(), room: text().notNull(), by: text().notNull(), text: text().notNull(), sent: timestamp().defaultNow() });
