import { drizzle, type PostgresJsDatabase } from "drizzle-orm/postgres-js";
import { sql } from "drizzle-orm";

export type Database = PostgresJsDatabase;
export type UserRow = { id: string; name: string };
export type ProductRow = { id: string; name: string; price: { minor: number; currency: string } };
export type StockRow = { count: number };
export type ReviewRow = { id: string; text: string };
export type CartRow = { items: { product: string; quantity: number }[] };

const rows = async <T>(db: Database, query: ReturnType<typeof sql>): Promise<T[]> => (await db.execute(query)) as unknown as T[];

export function connect(url: string): Database {
  return drizzle(url);
}
export async function userById(db: Database, id: string): Promise<UserRow | undefined> {
  return (await rows<UserRow>(db, sql`select id, name from users where id = ${id}`))[0];
}
export async function allProducts(db: Database): Promise<ProductRow[]> {
  return rows(db, sql`select id, name, price from products order by name`);
}
export async function productById(db: Database, id: string): Promise<ProductRow | undefined> {
  return (await rows<ProductRow>(db, sql`select id, name, price from products where id = ${id}`))[0];
}
export async function stockOf(db: Database, product: string): Promise<StockRow> {
  return (await rows<StockRow>(db, sql`select count from stock where product = ${product}`))[0] ?? { count: 0 };
}
export async function reviewsOf(db: Database, product: string): Promise<ReviewRow[]> {
  return rows(db, sql`select id, text from reviews where product = ${product} order by written desc`);
}
export async function viewedBy(db: Database, person: string): Promise<ProductRow[]> {
  return rows(db, sql`select p.id, p.name, p.price from views v join products p on p.id = v.product where v.person = ${person} order by v.seen desc limit 5`);
}
export async function cartOf(db: Database, owner: string): Promise<CartRow> {
  return { items: await rows(db, sql`select product, quantity from cart_lines where owner = ${owner} order by added`) };
}
/** A product that's in the cart already stays as it is, so adding it twice does nothing more. */
export async function addToCart(db: Database, owner: string, product: string): Promise<CartRow> {
  await db.execute(sql`insert into cart_lines (owner, product, quantity, added) values (${owner}, ${product}, 1, now()) on conflict do nothing`);
  return cartOf(db, owner);
}
