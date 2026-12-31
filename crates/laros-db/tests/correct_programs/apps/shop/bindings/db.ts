import { drizzle, type PostgresJsDatabase } from "drizzle-orm/postgres-js";
import { sql } from "drizzle-orm";

export type Database = PostgresJsDatabase;
export type UserRow = { id: string; name: string; email: string; passwordHash: string };
export type Money = { minor: number; currency: string };
export type ProductRow = { id: string; name: string; price: Money; was: Money | null; category: string; light: string; tags: string[]; left: number };
export type LineRow = { product: string; name: string; price: Money; count: number };
export type CartRow = { id: string; items: LineRow[]; orderId: string };
export type OrderRow = { id: string; customer: string; lines: LineRow[]; status: StatusRow };
export type StatusRow = { $: string; at?: string; parcel?: string };
export type NewLine = { product: string; count: number; price: Money };

const rows = async <T>(db: Database, query: ReturnType<typeof sql>): Promise<T[]> => (await db.execute(query)) as unknown as T[];

export function connect(url: string): Database {
  return drizzle(url);
}
export async function userById(db: Database, id: string): Promise<UserRow | undefined> {
  return (await rows<UserRow>(db, sql`select * from users where id = ${id}`))[0];
}
export async function userByEmail(db: Database, email: string): Promise<UserRow | undefined> {
  return (await rows<UserRow>(db, sql`select * from users where email = lower(${email})`))[0];
}
export async function roleOf(db: Database, id: string): Promise<string | null> {
  return (await rows<{ role: string }>(db, sql`select role from users where id = ${id}`))[0]?.role ?? null;
}
export async function productRows(db: Database, id: string | null): Promise<ProductRow[]> {
  return rows(db, sql`select * from products where ${id}::text is null or id = ${id}`);
}
export async function takeFromStock(db: Database, id: string, count: number): Promise<boolean> {
  return (await rows(db, sql`update products set "left" = "left" - ${count} where id = ${id} and "left" >= ${count} returning id`)).length > 0;
}
export async function insertOrder(db: Database, owner: string, id: string, lines: NewLine[]): Promise<OrderRow> {
  await db.execute(sql`insert into orders (id, customer, lines) values (${id}, ${owner}, ${JSON.stringify(lines)}) on conflict do nothing`);
  return (await orderById(db, owner, id))!;
}
export async function ordersOf(db: Database, owner: string): Promise<OrderRow[]> {
  return rows(db, sql`select * from orders where customer = ${owner} order by id desc`);
}
export async function orderById(db: Database, owner: string, id: string): Promise<OrderRow | undefined> {
  return (await rows<OrderRow>(db, sql`select * from orders where customer = ${owner} and id = ${id}`))[0];
}
/** Empties the cart too, but only one that still holds this order. `version` is its next `orderId`. */
export async function setPaid(db: Database, owner: string, id: string, version: string): Promise<void> {
  await db.execute(sql`
    with paid as (update orders set status = jsonb_build_object('$', 'Paid', 'at', now()) where customer = ${owner} and id = ${id}),
      cart as (update carts set "orderId" = ${version} where owner = ${owner} and "orderId" = ${id} returning id)
    delete from cart_lines using cart where cart_lines.cart = cart.id`);
}

// A cart of somebody signed in is found by its owner. A guest's is found by its id, and only while it has no owner.
const isOf = (owner: string | null, guest: string | null) => (owner === null ? sql`id = ${guest} and owner is null` : sql`owner = ${owner}`);

async function cartWhere(db: Database, isIt: ReturnType<typeof sql>): Promise<CartRow | undefined> {
  return (await rows<CartRow>(db, sql`
    select id, "orderId", coalesce((
      select jsonb_agg(jsonb_build_object('product', product, 'name', name, 'price', price, 'count', count) order by added)
      from cart_lines where cart = carts.id
    ), '[]') as items
    from carts where ${isIt}`))[0];
}
export async function ownersCart(db: Database, owner: string): Promise<CartRow | undefined> {
  return cartWhere(db, isOf(owner, null));
}
export async function guestsCart(db: Database, id: string): Promise<CartRow | undefined> {
  return cartWhere(db, isOf(null, id));
}

// Each change to a cart is one statement, so nobody ever reads half of it.

/** Makes the cart with this `id` if there is none yet. A plant that's in it already gets the line's count. */
export async function addCartLine(db: Database, owner: string | null, id: string, line: LineRow, version: string): Promise<void> {
  const there = owner === null ? sql`(id) do update set "orderId" = ${version} where carts.owner is null` : sql`(owner) do update set "orderId" = ${version}`;
  await db.execute(sql`
    with cart as (insert into carts (id, owner, "orderId") values (${id}, ${owner}, ${version}) on conflict ${there} returning id)
    insert into cart_lines (cart, product, name, price, count, added)
    select id, ${line.product}, ${line.name}, ${JSON.stringify(line.price)}::jsonb, ${line.count}::int, now() from cart
    on conflict (cart, product) do update set name = excluded.name, price = excluded.price, count = excluded.count`);
}
export async function removeCartLine(db: Database, owner: string | null, guest: string | null, product: string, version: string): Promise<void> {
  await db.execute(sql`
    with cart as (update carts set "orderId" = ${version} where ${isOf(owner, guest)} returning id)
    delete from cart_lines using cart where cart_lines.cart = cart.id and product = ${product}`);
}
/** Moves a guest's lines into the owner's cart, which gets this `id` if it's the first. The larger count stays. */
export async function moveGuestCart(db: Database, owner: string, guest: string, id: string, version: string): Promise<void> {
  await db.execute(sql`
    with moved as (
        delete from cart_lines where cart = (select id from carts where ${isOf(null, guest)}) returning product, name, price, count, added
      ),
      gone as (delete from carts where ${isOf(null, guest)}),
      cart as (
        insert into carts (id, owner, "orderId") select ${id}, ${owner}, ${version} where exists (select from moved)
        on conflict (owner) do update set "orderId" = ${version} returning id
      )
    insert into cart_lines (cart, product, name, price, count, added)
    select cart.id, moved.product, moved.name, moved.price, moved.count, moved.added from cart, moved
    on conflict (cart, product) do update set count = greatest(cart_lines.count, excluded.count)`);
}
